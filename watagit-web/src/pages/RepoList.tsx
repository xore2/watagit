import { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { FolderGit2 } from 'lucide-react';

export default function RepoList() {
  const [repos, setRepos] = useState<string[]>([]);
  const [loading, setLoading] = useState<boolean>(true); // Initialize as true since we fetch immediately
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    fetch('/api/index.json') 
      .then(res => {
        if (!res.ok) throw new Error(`HTTP ${res.status}`);
        return res.json();
      })
      .then(data => {
        setRepos(data);
        setLoading(false);
      })
      .catch(err => {
        console.error("Failed to load repo list:", err);
        setError("Could not load repositories.");
        setLoading(false);
      });
  }, []);

  return (
    <div className="min-h-screen bg-white text-gray-900 p-6 max-w-3xl mx-auto">
      <h1 className="text-xl font-bold border-b pb-4 mb-4">Repositories</h1>
      <ul className="divide-y">
        {repos.map(name => (
          <li key={name}>
            <Link 
              to={`/repo/${name}`} 
              className="flex items-center gap-2 py-3 hover:bg-gray-50 px-2 rounded transition-colors group"
            >
              <FolderGit2 size={16} className="text-gray-400 group-hover:text-blue-500 transition-colors" />
              <span className="font-medium text-gray-700 group-hover:text-blue-600 transition-colors">{name}</span>
            </Link>
          </li>
        ))}
      </ul>
    </div>
  );
}