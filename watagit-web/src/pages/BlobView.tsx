import { useEffect, useState } from 'react';
import { useParams, Link } from 'react-router-dom';
import { ArrowLeft, FileCode } from 'lucide-react';

interface BlobData {
  path: string;
  content: string;
}

export default function BlobView() {
  const { name, '*': filePath } = useParams(); // Get wildcard path
  const [file, setFile] = useState<BlobData | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!name || !filePath) return;
    
    // Decode URL-encoded path (e.g., src%2Fmain.rs -> src/main.rs)
    const decodedPath = decodeURIComponent(filePath);

    fetch(`http://localhost:8000/json/${name}.json`)
      .then(res => res.json())
      .then((data: any) => {
        // Find the file in the tree array
        const found = data.tree.find((f: any) => f.path === decodedPath);
        if (found) {
          setFile({ path: found.path, content: found.content });
        } else {
          setFile(null); // Not found
        }
        setLoading(false);
      })
      .catch(err => {
        console.error(err);
        setLoading(false);
      });
  }, [name, filePath]);

  if (loading) return <div className="p-8 text-gray-500">Loading file...</div>;
  if (!file) return <div className="p-8 text-red-500">File not found.</div>;

  return (
    <div className="min-h-screen bg-white text-gray-900 font-mono p-6 max-w-4xl mx-auto">
      
      {/* Header */}
      <header className="mb-6 flex items-center justify-between border-b pb-4">
        <div className="flex items-center gap-4">
          <Link to={`/repo/${name}`} className="text-sm text-blue-600 hover:underline flex items-center gap-1">
            <ArrowLeft size={14} /> Back to Repo
          </Link>
          <h1 className="text-lg font-bold flex items-center gap-2">
            <FileCode size={18} className="text-gray-500"/>
            {file.path}
          </h1>
        </div>
      </header>

      {/* Code Viewer */}
      <div className="bg-gray-900 rounded-md overflow-hidden shadow-lg">
        <pre className="p-4 text-sm text-gray-100 overflow-x-auto leading-relaxed">
          <code>{file.content}</code>
        </pre>
      </div>

    </div>
  );
}